# Rule texts: sessions, restart and launching

Farhelm's written rules about launching, restarting, deleting and listing sessions say what the app really does, with
the reason where a gap is accepted. Nothing changes in how the app behaves.

## Goal

- The launcher rule says which folders stay tied to the machine they came from. It says that a Clone's own folder, one
  picked with Browse or typed, and one from a template that names no host are not tied, and why that is accepted.
- The launcher rule quotes the app's message with "Choose", not "Pick".
- The Templates rule no longer lists Duplicate among the buttons outside the editor.
- The tab strip rule says that the launcher uses the shared strip.
- The launch command rule says that words after a bare `--` in Custom flags are sent again on every Restart.
- The restart rules say again that Restart with runs the new launch's start command when Claude saved nothing. They also
  accept two gaps for agents in a terminal: a Restart refused after the agent was stopped, and a new Grok conversation
  ignored after the computer's clock was set back.
- The rule about deleting a session in a sandbox or container says what happens after the "still deleting" answer.
- The rules for sessions from before launch kinds point to each other, and name the advice each refusal really gives.
- The consent rules say when a refused Replace has already created its new session, how long the two accepted gaps last,
  and why a late terminal tab may close with the others.
- One principle covers settings: a control may show its own choice while it is being saved, and an unsaved choice
  applies nowhere else, apart from the layout values the rule names.
- The session list rules quote "list truncated" and no longer promise a warning about unsupported filters.
- No product code changes. Only rule texts, history, comments, test docs and one test assertion do.

## Outcomes

PR 1:

- `clone-and-browse-folders-not-tied-to-machine.md` (`fix spec`): R-EJQPF states that only folders from a host's history
  are tied to the machine they came from, and why: accepting a new machine keeps the entry one logical host. No code
  change.
- `trailing-r-ejqpf-pick-vs-choose.md` (`fix spec`): change "Pick" to "Choose" in R-EJQPF's quotation. No code change.
  `folders-stay-with-their-machine` already does it, so only the bookkeeping is left.

PR 2:

- `trailing-r-w310d-lists-duplicate-outside-editor.md` (`fix spec`): remove Duplicate from R-W310D's examples. No code
  change.

PR 3:

- `launcher-tab-strip-rule-stale.md` (`fix spec`): correct R-XBXJ6 and the two stale comments. No code change.

PR 4:

- `trailing-restart-resends-custom-operands.md` (`fix spec`): state in R-DHX8N that such words are sent again on
  Restart. No code change.

PR 5:

- `trailing-r-p529b-and-r-kfy26-dropped-obligations.md` (`fix spec`): restore the replacement-launch clause in R-KFY26's
  detail, and give R-P529B's detail a sentence that points to R-1CJK0, R-6T8VQ and R-19PR4. No code change.
- `restart-races-conversation-switch.md` (`fix spec`): say in R-BPTZ2 that the refusal after the stop is accepted for
  terminal agents too, because comparing once more just before the stop would only narrow the window. No code change.
- `grok-clock-step-back-keeps-old-conversation.md` (`fix spec`): restore the earlier acceptance and its reason to
  R-AZTQ6: ordering reports by arrival after the clock moved back would risk accepting late ones. No code change.

PR 6:

- `trailing-r-c6p0z-still-scopes-non-restartable.md` (`fix code`): keep R-C6P0Z's sentence, which the maintainer kept on
  purpose on 2026-12-12, and point it to R-2DFP2 for the general case. About 5 lines, tests included. Despite its type,
  the outcome asks for no code.
- `trailing-r-ey4z6-stale-agent-clone-remedy.md` (`fix spec`): reword R-EY4Z6 so that agent clone names Clone alone and
  the other three keep their remedy. Optionally assert the wording in the legacy clone test. No code change.

PR 7:

- `trailing-consent-rules-misstate-replace-and-gaps.md` (`fix spec`): limit R-SBZ3E's statement to a refusal of the
  final delete, and name the longer gaps in R-MSEN9. No code change.

PR 8:

- `late-tab-closed-by-open-delete-question.md` (`fix spec`): add one sentence to R-7KJS4 with the reason for a tab that
  opens after the question: the user cannot type into a tab while the question holds the keyboard. No code change.

PR 9:

- `unsaved-setting-rules-disagree.md` (`fix spec`): state one principle in R-H800G, R-51HMW and R-898GY: a control may
  show its own pending choice until the save's reply, and an unsaved choice never applies outside that control. Align
  R-Z9VG6, R-MX3GK and R-P8E54 with it. No code change.

PR 10:

- `cut-session-list-wording-differs-from-spec.md` (`fix spec`): bring R-39S32, R-CTQCG, R-CYJQ1, R-XDAA9 and the stale
  test comments in line with the current behavior. No code change.

No outcome sets a size gate. The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are
binding.

## Decisions already made

From the maintainer, on 2026-12-24:

- "Change two in the app, accept the rest": five of these findings (the Clone and Browse folder, the words after `--`,
  the Restart refused after the stop, the Grok clock, the late tab) are written into the rules, with the reason.
- "Correct them all": the other nine correct rules that are wrong or contradict each other. If a rule and the app
  disagree and the app looks wrong, it comes back as a question. None of the nine is such a case.
- Settled with `folders-stay-with-their-machine`: a folder set by a template that also names its host is tied to that
  machine. That is an exception to "only folders from a host's history".

The planner's choices:

- **Consent rules get two PRs of their own** (7 and 8), one per outcome, because a change to a rule about consent never
  shares a PR.
- **The layout values that apply at once stay an exception to the settings principle.** The outcome's sentence allows
  none, but the sidebar width, the terminal text size, Compact, a group's collapse and the host rail's expansion change
  the window at once. The app does this on purpose and tests it, and the finding asks to name them. Leaving them out
  would make the corrected rule false. R-51HMW names them, without a count. Its remark that a shared mechanism waits for
  a third such value goes, because the list's queued preferences are that mechanism.
- **R-MX3GK loses the idea of an app-wide choice that is taken back.** The outcome left open whether the voice shortcut
  and the microphone apply before they are saved. They do not. The shortcut and the recording read the saved value
  (`shortcut` and the device lookup in `crates/gui/farhelm-gui/src/voice/controller.rs`), and the picker beside the
  session switches only once the helm has accepted (`save` in `crates/gui/farhelm-gui/src/voice/overlay.rs`).
- **The rules that list accepted tracking gaps by ID gain R-AZTQ6** (R-75ND8, R-3XDE5, R-Q6EV7). Otherwise they would
  still call the accepted Grok case a defect.
- **R-8WHZV is aligned too.** It says that a trust hint stays on screen until its own Don't show again is saved. The app
  hides it at once and tests that, as the principle allows. Left alone, it would contradict the new R-P8E54. R-RPWDP
  still describes the old app's queue, which showed a dismissal before it was saved, so it is corrected with it.
- **R-505C2 and R-8X97J get an exception.** They say that New's default host never follows its entry to a new machine.
  Once New is open, it does, and the outcome accepts the launch that follows. R-EJQPF already says so for New's own
  folder.
- **R-MX3GK says what "at once" means.** R-Y77ME (frame colors) and R-VSRPH (link clicks) say that a choice applies
  immediately. One sentence in R-MX3GK covers them, instead of an edit in each.
- **R-YX48Z is aligned with R-EJQPF**, because it says without limits that the binding is the guard.
- **Comments that these edits make false are corrected in the same PR.** That includes comments that put the old list
  wording in quotes as the app's words. It is mechanical and changes no behavior.
- **The legacy clone test asserts the advice.** The outcome makes that optional. It is one line, and it keeps agents
  from being pointed at Replace with again.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-EJQPF,
  R-YX48Z, R-505C2, R-8X97J, R-BPTZ2, R-AZTQ6, R-75ND8, R-3XDE5, R-Q6EV7, R-SBZ3E, R-MSEN9, R-7KJS4, R-51HMW, R-XDAA9.

## Implementation outline

"Must change" below holds every rule text in full. A queued plan may have changed a rule meanwhile: start from the text
then on `main`, add only this plan's change, and keep the other plan's words.

Every PR is of type `docs`. It needs no changelog fragment. The checks are the formatters on the changed files,
`python3 -B scripts/spec-for check` and `python3 scripts/check-agents-md.py`. A PR that changes a Rust comment or test
also gets what `.agents/validation.md` asks for that crate, as narrow as possible. The summary section of
`CONTRACT/destructive-consent.md` and the file `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` are close to their size
limits, so a longer text there fails the check.

**PR 1, launcher folders.** Edit R-EJQPF, R-YX48Z, R-505C2 and R-8X97J. First confirm that `main` says "Choose the host
or folder again before launching." in R-EJQPF. If it still says "Pick", change it here. `folder_install` in
`crates/gui/farhelm-gui/src/launcher/draft.rs` and its doc already describe the unbound folders. No test, since nothing
behaves differently. Not built: a check of the machine for a Clone or a Browse pick.

The doc of `CreateSessionBody::expected_incarnation` in `crates/farhelm-proto/src/session_requests.rs` promises a
refusal that R-EJQPF now says is missing. New text: "The host connection this request was built for
(`HostView::incarnation`). A host retargeted or adopted onto another installation after that refuses the create rather
than launching elsewhere. An earlier change is not caught here; R-EJQPF says which folders are guarded against it." It
names no moment, because that differs: after a wake the request is built later than the press of Launch (R-MQ2SJ).

**PR 2, Templates focus.** Edit R-W310D. `leave_tests.rs` in `crates/gui/farhelm-gui/src/templates/` already expects
focus back on Duplicate.

**PR 3, tab strip.** Edit R-XBXJ6, R-FD7CR and R-PPBCM. Correct the doc of `on_enter_choice` in
`crates/gui/farhelm-gui/src/components/mod.rs` ("which the launcher draws itself") and the doc of
`an_areas_own_tab_takes_the_enter_rule_through_the_helper` in
`crates/gui/farhelm-gui/src/components/tests/enter_choice.rs` ("the launcher draws its own Agent and Command tabs").
Both should say that the shared tab strip uses the helper, and that the launcher's tabs are that strip. The doc of
`enter_choice` in the same `mod.rs` ("an area's own controls") and the module doc of `enter_choice.rs` ("as an area's
own tab uses it") get the same correction. The test stays, as the one test of the helper's whole contract.

**PR 4, words after `--`.** Edit R-DHX8N. `custom_delimiter_keeps_every_farhelm_argument_in_options` in
`crates/farhelm-helm/src/launches.rs` already pins that the resume command carries the words. Uncertain: what each agent
does with the words on resume. Nobody ran it, so the rule makes no claim beyond that.

**PR 5, restart.** Edit R-KFY26, R-P529B, R-BPTZ2, R-AZTQ6, R-75ND8, R-3XDE5 and R-Q6EV7.

- R-BPTZ2 describes `begin_relaunch_named` in `crates/farhelm-supervisor/src/store.rs`, which answers `OfferChanged`
  when the recorded conversation changed since Restart read it. By then the agent has been stopped.
- R-AZTQ6 describes `merge_report` in `crates/farhelm-supervisor/src/agent_kind/grok.rs`. Uncertain: whether Grok takes
  its times from the computer's clock. The rule says "can".
- For the conversation that is not saved yet, the finding names Codex after a clear. Grok after a new conversation, Pi
  and OMP do the same, so R-BPTZ2 names no agent but Claude, whose Restart stays available.
- Not built: a second comparison before the stop, ordering by arrival, or a notification.

**PR 6, older sessions.** Edit R-C6P0Z and R-EY4Z6. In `clone_of_a_legacy_source_is_refused_with_a_remedy`
(`crates/farhelm-helm/src/agent_requests.rs`), assert that the message contains "with Clone" and not "Replace with", and
say so in the test's doc. Another test pins the same words for a retired source only.

**PR 7, refused consent.** Edit R-SBZ3E and R-MSEN9. R-2PHC8, R-QT4W7 and R-G7ACS already say the right thing.

**PR 8, late tab.** Edit R-7KJS4.

**PR 9, unsaved settings.** Edit R-H800G, R-51HMW, R-898GY, R-Z9VG6, R-KG94Z, R-MX3GK, R-P8E54, R-8WHZV and R-RPWDP.

- Four comments become false or already are: "It is the second of the two values a view shows ahead of the store" in the
  module docs of `crates/gui/farhelm-gui/src/terminal/text_size.rs`, and "one of the two exceptions to the store rule"
  and "the store rule's one exception" (twice, wrapped over two lines) in `crates/gui/farhelm-gui/src/sidebar.rs`. Each
  should cite R-51HMW without a count. The first sentence quoted from `sidebar.rs` ends "the terminal text size's step
  is the other", which goes too.
- The doc of `the_band_follows_only_the_stored_dismissal` says that the band shows only what the helm stores. Add its
  own pending Don't show again.
- R-KBJZH, R-GP73S, R-WTXW1 and R-D9AFP stay as they are and agree with the new texts. R-D9AFP is about failed saves
  that show no error: Compact is one of the named layout values, the last selection is the session already open, and a
  refused list order goes back at once.

**PR 10, cut lists.** Edit R-39S32, R-CTQCG, R-CYJQ1 and R-XDAA9.

- Correct the test docs of `a_cut_empty_answer_says_only_what_could_be_read`
  (`crates/gui/farhelm-gui/src/session_list/filters/tests.rs`) and
  `the_count_is_named_and_helped_as_sessions_and_its_text` (`crates/gui/farhelm-gui/src/session_list/order/tests.rs`) to
  the sentences their assertions already expect. The doc of `the_count_line_says_n_or_n_of_m_and_a_cut_list_warns`
  (`crates/gui/farhelm-gui/src/session_list/tests.rs`) credits the words to R-CYJQ1; they are R-39S32's.
- Comments in `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-proto/src/ui_channel.rs`,
  `crates/farhelm-supervisor/src/service/listing.rs`, and `sessions.rs`, `aggregate.rs`, `client.rs`, `manager.rs`,
  `store.rs` and `ui_channel_tests.rs` in `crates/farhelm-helm/src/` quote "could not read to the end" as the app's
  words, some of them wrapped over two lines. Write "the cut-list notice (R-39S32)" there instead of a quotation, so
  that the next change of words needs no sweep. `ui_channel_tests.rs` words it "could not read the list to the end", and
  a second comment in `client.rs` says that the reply "tells the user the list could not be read to the end". Comments
  that only say a list was or was not read to the end stay.
- In `docs/gpui/parity/sidebar-and-session-view.md`, delete ", though R-CYJQ1 still names the warning", which becomes
  false.

## PR stack

| #  | Bookmark                | Findings                                                                                                                               | Rough size (lines) | Rule files edited                                                                                                                                                                                                                                                                                                                       |
| -- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------- | ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-launcher-folders`   | `clone-and-browse-folders-not-tied-to-machine`, `trailing-r-ejqpf-pick-vs-choose`                                                      | 45                 | `CONTRACT/launcher-flow.md`, `CONTRACT/hosts-connection.md`                                                                                                                                                                                                                                                                             |
| 2  | `02-templates-focus`    | `trailing-r-w310d-lists-duplicate-outside-editor`                                                                                      | 5                  | `CONTRACT/templates.md`                                                                                                                                                                                                                                                                                                                 |
| 3  | `03-tab-strip`          | `launcher-tab-strip-rule-stale`                                                                                                        | 25                 | `crates/gui/farhelm-gui/src/components/CONTRACT.md`                                                                                                                                                                                                                                                                                     |
| 4  | `04-words-after-dashes` | `trailing-restart-resends-custom-operands`                                                                                             | 15                 | `crates/farhelm-helm/src/launches/CONTRACT.md`                                                                                                                                                                                                                                                                                          |
| 5  | `05-restart-gaps`       | `trailing-r-p529b-and-r-kfy26-dropped-obligations`, `restart-races-conversation-switch`, `grok-clock-step-back-keeps-old-conversation` | 55                 | `CONTRACT/sessions-restart.md`, `CONTRACT/harness-grok.md`, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`                                                                                                                                                                                                                       |
| 6  | `06-older-sessions`     | `trailing-r-c6p0z-still-scopes-non-restartable`, `trailing-r-ey4z6-stale-agent-clone-remedy`                                           | 20                 | `CONTRACT/durability-and-upgrades.md`                                                                                                                                                                                                                                                                                                   |
| 7  | `07-refused-consent`    | `trailing-consent-rules-misstate-replace-and-gaps`                                                                                     | 20                 | `CONTRACT/destructive-consent.md`                                                                                                                                                                                                                                                                                                       |
| 8  | `08-late-tab`           | `late-tab-closed-by-open-delete-question`                                                                                              | 10                 | `CONTRACT/destructive-consent.md`                                                                                                                                                                                                                                                                                                       |
| 9  | `09-unsaved-settings`   | `unsaved-setting-rules-disagree`                                                                                                       | 85                 | `crates/gui/farhelm-gui/src/store/CONTRACT.md`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`, `crates/gui/farhelm-gui/INTERNALS.md`, `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, `crates/gui/farhelm-gui/src/settings/INTERNALS.md`, `crates/farhelm-helm/src/launches/INTERNALS.md`, `CONTRACT/settings-and-preferences.md` |
| 10 | `10-cut-list-words`     | `cut-session-list-wording-differs-from-spec`                                                                                           | 50                 | `CONTRACT/session-list.md`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`                                                                                                                                                                                                                                                            |

PR 5's three outcomes all change `CONTRACT/sessions-restart.md`, and PR 6's two share a section of one file.

Entries in `spec-lore/` come with each PR as listed under "Must change".

## Dependencies

- `folders-stay-with-their-machine`: it changes which folders R-EJQPF ties to their machine. The new text here describes
  the folders it leaves out, and would be wrong before it lands.

Shared text that orders nothing:

- `restart-finds-the-conversation` rewrites R-KFY26 twice, and one sentence of R-75ND8's detail. It says to keep the
  Restart with clause of PR 5. The clause is a sentence of its own, true beside each of those texts.
- `agents-start-behind-wrappers` adds R-6HGQG to the lists in R-75ND8, R-3XDE5 and R-Q6EV7. PR 5 adds R-AZTQ6 to them.
- `direct-agent-codex` changes R-DHX8N, R-3XDE5, R-75ND8, R-BPTZ2 and another sentence of R-8WHZV for a second directly
  integrated agent.
- `accept-six-edge-cases` (held) adds R-7KJS4 to the exceptions in R-MSEN9 (whichever lands second may have to shorten a
  summary to stay under the size limit), and changes R-7KJS4's heading, summary and detail. PR 8's sentence goes right
  after the "Accepted gap" sentence, before anything that plan added.
- `rules-hosts-and-app` corrects R-4NQ49, which still describes an optimistic save for Always update. PR 9 leaves that
  rule alone.
- `trust-stays-with-its-machine` adds a test to R-505C2's evidence.
- `always-ask-before-hidden-loss` and `bulk-actions-cover-what-you-see` change R-G7ACS and keep the gap that R-MSEN9
  points to. `deletes-finish-or-say-why` changes R-1CJK0, which R-P529B then cites.
- `replies-match-session-changes` changes when Replace refuses before it creates anything (R-QT4W7). PR 7's text holds
  either way.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/rules-sessions-and-launching`: after claiming the plan, find its directory with
`cargo xtask records path plan/rules-sessions-and-launching`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/rules-sessions-and-launching/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-rules-sessions-and-launching-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-STXSN, R-4DGJ9: a product part governs its module rules, and contracts elsewhere are reconciled with a changed
  decision.
- R-SMCM7, R-F64VS, R-765KA: decisions the maintainer confirmed are recorded, and not changed without the maintainer.
- R-MXNY1, R-NEN0F, R-T9NMW: a host entry stays one logical host when its machine changes, and a changed identity is
  asked about.
- R-4B1P8, R-VDHBP, R-NQMYN, R-GTHSB, R-AQDRR, R-CK99T, R-DVF7R, R-N5PTQ: which history and template folders stay with
  their installation.
- R-MQ2SJ, R-0AXBD, R-M29V6: which connection a create carries after a wake, a YOLO answer or a guarded Replace.
- R-2SRFP: what a launch shows is current.
- R-1AB5B, R-DK175: where focus goes after Keep editing.
- R-YPHS5, R-YPT41, R-NJES0: the Enter rule of choice controls, and what a control must declare.
- R-Q5K2X, R-P62NG, R-TW6AZ, R-72T7N, R-KXBBT, R-B6R2W, R-JB7V7, R-F6ZGS, R-QTED7: where Farhelm's arguments and the
  user's words stand, and that Farhelm's own first prompt is never repeated.
- R-0ASFV, R-NWSAY, R-XH7Z4, R-3VMY2, R-8NVQA, R-J0AV3, R-GC9N8, R-WB6GW, R-T7RS3, R-6HGQG, R-WACKN, R-RW2D3, R-XV9Y4,
  R-8DKG3, R-S249S, R-816JY, R-H4XZZ, R-8XGJP, R-2S4A6, R-D91AD, R-F9K19, R-ATR1C, R-A4311, R-4A28N: when a Restart may
  start fresh or lose track.
- R-8G7M0, R-2AHS7, R-P5SW6, R-J5WYD, R-5JY58, R-MJ1HM, R-YA6QK: the last comparison before a relaunch, and Grok's
  reports.
- R-TXQH8, R-92RSQ, R-2DFP2, R-X7AK4, R-2RVX3, R-33S1Z, R-FZD2N, R-P3M2C, R-89YGK, R-JF35D, R-H7DBX, R-XAK2B: older
  sessions, their card, and what an agent may be pointed to.
- R-1CJK0, R-6T8VQ, R-19PR4, R-9DAVH, R-6EA17: slow Deletes in a sandbox or container.
- R-9BG71, R-2PHC8, R-G7ACS, R-QT4W7, R-5939G, R-45WFZ, R-6DWQA, R-PAD9D, R-WBB7X: the consent guards, their accepted
  gaps, and a Replace whose delete fails.
- R-GP73S, R-FN7TM, R-ZAXXN, R-D9AFP, R-KJ5VF, R-0GZCQ, R-0G3BT, R-FX96Y, R-KBJZH, R-WTXW1, R-TH7YZ, R-2G9MF, R-1PRZX,
  R-NR1D5: how settings save, fail and show.
- R-W4RZH, R-DCSD3, R-JM7BE, R-EQ5F2, R-DQE51, R-83Z5B, R-YAEY1, R-6XCCZ, R-28GD0: a cut list claims only what it holds,
  and never proves that a session is gone.

### Must change

The maintainer's triage decisions of 2026-12-24 settle the meaning of every change here, so no question is open. The
maintainer approved the exact words of the consent rules and of the confirmed rules on 2026-12-24, so the executor needs
no further approval. Text not quoted stays.

#### PR 1

**R-EJQPF**, `CONTRACT/launcher-flow.md`. Follows from the outcome, which accepts the gap and gives the reason.
"Current" is the text that `folders-stay-with-their-machine` leaves.

- Current summary: "A folder taken from a host's history, or set by a template that also names its host, stays bound to
  that installation; if the host row now names another installation, Launch refuses it with a fixed message until the
  host or folder is chosen again."
- Proposed summary: "A folder taken from a host's history, or set by a template that also names its host, stays bound to
  that installation; if the host row now names another installation, Launch refuses it with a fixed message until the
  host or folder is chosen again. A Clone's own folder and one picked with Browse or typed are bound to nothing
  (accepted, in detail)."
- Current detail: "A folder the user took from a host's history (a recent setup, a saved folder), a folder set by a
  template that also names an ordinary host (R-N5PTQ), and New's folder from the open session or the history stay bound
  to the installation they came from. Switching to a managed checkout and back does not end that. Once that host row
  names another installation, a folder the user took, or a template set this way, is refused at Launch with "This host
  now connects to a different machine or Farhelm setup than the one that folder came from. Choose the host or folder
  again before launching.", said under the host too, until the user chooses the host or a folder again. New's folder,
  while untouched, is instead decided again for the new installation."
- Proposed detail: "A folder the user took from a host's history (a recent setup, a saved folder), a folder set by a
  template that also names an ordinary host (R-N5PTQ), and New's folder from the open session or the history stay bound
  to the installation they came from. Switching to a managed checkout and back does not end that. Once that host row
  names another installation, a folder the user took, or a template set this way, is refused at Launch with "This host
  now connects to a different machine or Farhelm setup than the one that folder came from. Choose the host or folder
  again before launching.", said under the host too, until the user chooses the host or a folder again. New's folder,
  while untouched, is instead decided again for the new installation." Then a new paragraph: "Accepted: some folders in
  New and Clone are bound to nothing: a Clone's own folder, one picked with Browse or typed, and one from a template
  that names no host. Replace with and Restart with keep their session's folder and act only on that session. If the
  host's entry comes to mean another machine while the launcher is open with such a folder, or while a refused launch
  waits to be pressed again, because the user changed its destination or accepted a new identity (R-NEN0F), Launch
  starts the agent at the same path on the new machine, if that folder exists there (R-YX48Z), and says nothing about
  where the folder came from. Why: accepting a new machine keeps the entry one logical host (R-MXNY1)."

**R-YX48Z**, same file. Follows from R-EJQPF's new text.

- Current summary: "The helm itself refuses only a missing folder; a path existing on two installations may hold
  different work, which is why the launcher binds folders to installations."
- Proposed summary: "The helm itself refuses only a missing folder; a path existing on two installations may hold
  different work, which is why the launcher binds some folders to installations (R-EJQPF)."
- Current detail: "A path that exists on both installations may hold different work, and the helm refuses only a missing
  one. The installation binding of R-EJQPF is what guards against launching into the other installation's same-named
  path."
- Proposed detail: "A path that exists on both installations may hold different work, and the helm refuses only a
  missing one. The installation binding of R-EJQPF is what guards against launching into the other installation's
  same-named path. Folders that rule leaves unbound have no such guard (accepted there)."

**R-505C2**, `CONTRACT/hosts-connection.md`. Follows from the outcome, which accepts exactly this launch.

- Current summary: "The New session dialog's default host and recent setups stay tied to the install the user saw; they
  do not follow the entry to a new identity."
- Proposed summary: "The New session dialog's default host and recent setups stay tied to the install the user saw; they
  do not follow the entry to a new identity, except that New, once open, keeps its host entry (accepted, in detail)."
- Current detail, which stays: "Beyond R-5QZ93 (recent setups are kept per target install): the New session dialog's
  default host is tied to the install the user saw too, and, unlike approvals and settings, neither follows the entry to
  a new identity."
- Proposed detail, a new paragraph after the current one: "Accepted: the default host is chosen when New opens. After
  that, and also when a refused launch is pressed again, New keeps its host entry. If the entry has a new identity by
  then, Launch goes to the new machine, unless R-EJQPF refuses the folder. New's own folder, while untouched, is first
  decided again for that machine (R-EJQPF)."

**R-8X97J**, `CONTRACT/launcher-flow.md`. Follows from R-505C2. The summary stays.

- Current detail: ""The host of the currently open session" means the install the user was looking at, not merely its
  registry row id: a row retargeted or adopted onto a different install after the session was selected falls back to the
  helm's own host rather than silently aiming the create at the successor. The comparison uses the registry's recorded
  install identity."
- Proposed detail: ""The host of the currently open session" means the install the user was looking at, not merely its
  registry row id: a row retargeted or adopted onto a different install after the session was selected falls back to the
  helm's own host rather than silently aiming the create at the successor. The comparison uses the registry's recorded
  install identity. It is made when New opens. After that New keeps its host entry, also onto a new identity and when a
  refused launch is pressed again (accepted, R-505C2)."

History, `spec-lore/HISTORY.md`, beside the entry that `folders-stay-with-their-machine` adds for R-EJQPF: "2026-12-24
(R-EJQPF, R-YX48Z, R-505C2, R-8X97J): the maintainer accepted that a Clone's own folder and one picked with Browse or
typed are not tied to the machine they came from, because accepting a new machine keeps the entry one logical host. Once
New is open, its default host follows the entry too; source: triage outcome
`clone-and-browse-folders-not-tied-to-machine.md`."

#### PR 2

**R-W310D**, `CONTRACT/templates.md`. Follows from the outcome. It agrees with R-1AB5B, which the maintainer approved.
The summary stays.

- Current detail, in part: "(for example, after clicking another template row, New, Duplicate, or Close when that click
  gave focus to a control outside the editor; a press that focused no control, as a macOS click, is judged by where
  focus was as the press began)"
- Proposed detail, in part: "(for example, after clicking another template row, New or Close when that click gave focus
  to a control outside the editor; a press that focused no control, as a macOS click, is judged by where focus was as
  the press began)"

#### PR 3

**R-XBXJ6**, `crates/gui/farhelm-gui/src/components/CONTRACT.md`. Follows from the outcome.

- Heading: "The launcher's tab strip" becomes "The tab strip's Enter rule".
- Current summary: "The launcher's own tab strip takes the Enter rule through `components::on_enter_choice`."
- Proposed summary: "The shared tab strip takes the choice controls' Enter rule through `components::on_enter_choice`
  when its owner gives it a main action, as the launcher does for its Agent and Command tabs."
- Current detail: "The launcher draws its own Agent and Command tab strip and gives its tabs the choice controls' Enter
  rule through `components::on_enter_choice`. That is no general exception to R-NJES0."
- Proposed detail: "The launcher's Agent and Command tabs are the shared `components::TabStrip`, not tabs of its own, so
  a change to the strip reaches them. Without a main action, as in Add Host, Enter only chooses the tab."
- `enforced_by` gains
  `test:crates/gui/farhelm-gui/src/components/tests/tab_strip.rs::the_tab_strip_moves_with_the_arrows_and_enter_chooses_then_launches`
  and keeps the helper's test.

**R-FD7CR**, same file. Follows from R-YPHS5 and the test the rule already cites.

- Current summary: "With the main action, a segment or chip applies its option first; other choice controls run it with
  the values shown."
- Proposed summary: "With the main action, a segment, chip or tab applies its option first; other choice controls run it
  with the values shown."
- Current detail, in part: "A segment or chip applies its option first, while a radio,"
- Proposed detail, in part: "A segment, chip or tab applies its option first, while a radio,"

**R-PPBCM**, same file. Follows from R-XBXJ6. The summary stays.

- Current detail, in part: "through an `on_enter` builder on the radio group, the checkbox and the select."
- Proposed detail, in part: "through an `on_enter` builder on the radio group, the checkbox, the select and the tab
  strip."

#### PR 4

**R-DHX8N**, `crates/farhelm-helm/src/launches/CONTRACT.md`. Follows from the outcome.

- Current summary: "The helm composes an agent start command with `{farhelm_args}` last and, for agent types with
  conversation reporting, a resume command of the start choices, the resume selector, then `{farhelm_args}`; in both,
  only a bare `--` in Custom flags and the words after it follow `{farhelm_args}`. OpenCode gets no resume command. A
  directly integrated agent's start command has no `{farhelm_args}` and it gets no resume command (detail)."
- Proposed summary: "The helm composes an agent start command with `{farhelm_args}` last and, for agent types with
  conversation reporting, a resume command of the start choices, the resume selector, then `{farhelm_args}`; in both,
  only a bare `--` in Custom flags and the words after it follow `{farhelm_args}`, so Restart sends those words again
  (accepted, detail). OpenCode gets no resume command. A directly integrated agent's start command has no
  `{farhelm_args}` and it gets no resume command (detail)."
- Current detail, which stays: "Each harness's resume selector is R-Q5K2X's: OMP's resume command, for example, is the
  start command's choices followed by `--resume <verified-absolute-file>`. A directly integrated agent (Antigravity
  (Farhelm)) speaks its protocol on its standard streams, so its start command has no `{farhelm_args}` and it has no
  resume command: Farhelm's arguments and the conversation to resume reach it over the protocol (R-TW6AZ)."
- Proposed detail, a new paragraph after the current one: "Accepted: words after a bare `--` in Custom flags, such as a
  standing first instruction, are part of the launch, so every Restart passes them to the agent again, normally together
  with the conversation it resumes. The agent may take them as a new message or refuse to resume. They are the user's
  own words, and Farhelm passes them on without interpreting them. A session's initial prompt is separate and never
  repeated (R-P62NG)."

History, `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`: "2026-12-24 (R-DHX8N): the maintainer accepted that
words after a bare `--` in Custom flags are sent again on every Restart; source: triage outcome
`trailing-restart-resends-custom-operands.md`."

#### PR 5

**R-KFY26**, `CONTRACT/sessions-restart.md`. Follows from the outcome. It restores what the 2026-11-26 decision says
("Restart with, the replacement's"). The summary stays.

- Current detail, first paragraph: "This covers Claude never having saved the conversation it reported (as before its
  first prompt) and a file missing after real turns alike: Restart runs the start command instead of failing to resume.
  R-0ASFV limits only the evidence allowance of R-XH7Z4, not this case."
- Proposed detail, first paragraph: "This covers Claude never having saved the conversation it reported (as before its
  first prompt) and a file missing after real turns alike: Restart runs the start command instead of failing to resume.
  On a Restart with, the start command it runs is the replacement launch's, not the old one's. R-0ASFV limits only the
  evidence allowance of R-XH7Z4, not this case."
- If `restart-finds-the-conversation` has landed, its first paragraph stays, and the new sentence goes before "R-0ASFV
  limits only".

**R-P529B**, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`. Follows from the outcome. The summary stays.

- Current detail: "Beyond R-6T8VQ, the request is `DELETE /api/sessions/{id}?delete_environment_session=true`
  (`environment_delete.rs`), with `failed_run` when R-5939G requires it, so never for a row that shows its agent ended.
  The separate whole-environment confirmation covers all sessions and runs. A timely success can show the
  remaining-session count and any cleanup notice."
- Proposed detail: "Beyond R-6T8VQ, the request is `DELETE /api/sessions/{id}?delete_environment_session=true`
  (`environment_delete.rs`), with `failed_run` when R-5939G requires it, so never for a row that shows its agent ended.
  The separate whole-environment confirmation covers all sessions and runs. A timely success can show the
  remaining-session count and any cleanup notice. After a 504 that says the Delete carries on, R-1CJK0 covers the
  missing count and R-6T8VQ the whole-environment Delete that is not offered at once; R-19PR4 covers both for
  containers."

**R-BPTZ2**, `CONTRACT/sessions-restart.md`. Follows from the outcome, which accepts the gap and gives the reason.

- Current summary: "After a session or its conversation is replaced, Restart may resume the previous conversation within
  a brief window, and Farhelm may then keep following it (accepted). For a directly integrated agent, Restart can keep
  the matching conversation and transcript it selected if a clear completes after that decision. It still refuses a
  mismatch already visible at the decision."
- Proposed summary: "After a session or its conversation is replaced, Restart may resume the previous conversation
  within a brief window, and Farhelm may then keep following it (accepted). A change recorded while Restart runs can
  also make it refuse after the agent was stopped, sometimes with no Restart on offer afterwards (accepted, detail). For
  a directly integrated agent, Restart can keep the matching conversation and transcript it selected if a clear
  completes after that decision. It still refuses a mismatch already visible at the decision."
- Current detail, first paragraph: "Replaced means by clicking, `/clear` in the agent, or similar. Farhelm then
  continues with the conversation Restart resumed instead of the one the agent had switched to."
- Proposed detail, a new paragraph after it: "For an agent in a terminal, Restart reads the recorded conversation before
  it stops the agent. If Farhelm records another one before the relaunch, or changes what it recorded for the same one,
  Restart's last comparison stops the relaunch, after the agent has been stopped, and the session keeps what was
  recorded last. A second Restart resumes that conversation if it can be resumed. If it cannot, because the agent had
  not saved it yet, Restart is then unavailable (R-F9K19), except where Claude's runs the start command (R-KFY26).
  Accepted: comparing once more just before the stop would only narrow the window."

**R-AZTQ6**, `CONTRACT/harness-grok.md`. Follows from the outcome.

- Current summary: "Grok ordering: a different UUID needs a strictly newer timestamp; the same UUID may advance but not
  lower it; enrichment inherits the selection's timestamp; the order survives a supervisor restart (ancestor correction
  in R-P5SW6). An equal repeat of the same UUID preserves an established path and may fill an absent one."
- Proposed summary: "Grok ordering: a different UUID needs a strictly newer timestamp, so a conversation started or
  loaded after the computer's clock is set back may be ignored (accepted, detail); the same UUID may advance but not
  lower it; enrichment inherits the selection's timestamp; the order survives a supervisor restart (ancestor correction
  in R-P5SW6). An equal repeat of the same UUID preserves an established path and may fill an absent one."
- Current detail, which stays: "A selection stores the callback's canonical RFC3339 timestamp in the locator. An equal
  repeat of the same UUID preserves an established path and may fill an absent one. Enrichment must match the selected
  UUID. This locator transition is what makes the order survive a supervisor restart. A recorded ancestor's correction
  is R-P5SW6."
- Proposed detail, a new paragraph after the current one: "Accepted: after the computer's clock is set back, a
  conversation that Grok starts or loads can carry an earlier time than the stored one. Farhelm then refuses it as
  older, without telling the user, and Restart resumes the earlier conversation, until Grok starts or loads a
  conversation with a later time than the stored one. Why: ordering reports by arrival instead would risk accepting late
  ones."

**R-75ND8**, `CONTRACT/sessions-restart.md`. Follows from R-AZTQ6.

- Current summary, in part: "(accepted tracking gaps: R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW, R-T7RS3, R-6BT3F, and
  R-Q6EV7's older launches with a bare `--` in Custom flags; evidence loss: R-XH7Z4)"
- Proposed summary, in part: "(accepted tracking gaps: R-BPTZ2, R-J0AV3, R-GC9N8, R-AZTQ6, R-WB6GW, R-T7RS3, R-6BT3F,
  and R-Q6EV7's older launches with a bare `--` in Custom flags; evidence loss: R-XH7Z4)"
- Current detail, in part: "The accepted tracking gaps under which Restart may resume an earlier conversation or none
  are R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW, R-T7RS3, R-6BT3F and R-Q6EV7's older launches with a bare `--` in Custom
  flags;"
- Proposed detail, in part: "The accepted tracking gaps under which Restart may resume an earlier conversation or none
  are R-BPTZ2, R-J0AV3, R-GC9N8, R-AZTQ6, R-WB6GW, R-T7RS3, R-6BT3F and R-Q6EV7's older launches with a bare `--` in
  Custom flags;"

**R-3XDE5**, same file, detail. Follows from R-AZTQ6.

- Current: "A Restart that silently loses the conversation is a bug, not a fallback, apart from the accepted cases
  R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW, R-T7RS3 and R-6BT3F name, and R-Q6EV7's older launches with a bare `--` in Custom
  flags."
- Proposed: "A Restart that silently loses the conversation is a bug, not a fallback, apart from the accepted cases
  R-BPTZ2, R-J0AV3, R-GC9N8, R-AZTQ6, R-WB6GW, R-T7RS3 and R-6BT3F name, and R-Q6EV7's older launches with a bare `--`
  in Custom flags."

**R-Q6EV7**, same file. Follows from R-AZTQ6.

- Current summary: "A new conversation Farhelm never learns of, leaving it undiscoverable long term, is a defect, except
  where an accepted gap names it (R-WB6GW, R-T7RS3, R-6BT3F's OMP agents, and older launches with a bare `--` in Custom
  flags, in detail)."
- Proposed summary: "A new conversation Farhelm never learns of, leaving it undiscoverable long term, is a defect,
  except where an accepted gap names it (R-WB6GW, R-T7RS3, R-6BT3F's OMP agents, R-AZTQ6's clock set back, and older
  launches with a bare `--` in Custom flags, in detail)."
- Current detail, in part: "The accepted exceptions are Codex conversations started through MCP or recorded with an
  unknown source (R-WB6GW), and a Codex session"
- Proposed detail, in part: "The accepted exceptions are a Grok conversation refused because the computer's clock was
  set back (R-AZTQ6), Codex conversations started through MCP or recorded with an unknown source (R-WB6GW), and a Codex
  session"

History, `spec-lore/HISTORY.md`, "Restart and resume":

- "2026-12-24 (R-BPTZ2): the maintainer accepted, for agents in a terminal too, that a conversation change during
  Restart can make it refuse after the agent was stopped; source: triage outcome
  `restart-races-conversation-switch.md`."
- "2026-12-24 (R-AZTQ6, R-75ND8, R-3XDE5, R-Q6EV7): the maintainer accepted that a Grok conversation started or loaded
  after the clock was set back is ignored. The old root spec said that competing selections fail closed without "a
  general event log or clock-recovery protocol" (until commit `b14f3355c`), and the rule had lost it; source: triage
  outcome `grok-clock-step-back-keeps-old-conversation.md`."

#### PR 6

**R-C6P0Z**, `CONTRACT/durability-and-upgrades.md`. Follows from the outcome. The rule has no detail and gets none.

- Current summary: "An interrupted legacy session that cannot be restarted offers Replace with in place of Replace."
- Proposed summary: "An interrupted legacy session that cannot be restarted offers Replace with in place of Replace; so
  does every other interrupted legacy session (R-2DFP2)."

**R-EY4Z6**, same file. Follows from the outcome. The rule has no detail today.

- Current summary: "Plain Replace, `farhelm agent clone`, `farhelm spawn --inherit-agent` and Restart with refuse a
  legacy session, with a remedy naming Replace with or a new launch."
- Proposed summary: "Plain Replace, `farhelm agent clone`, `farhelm spawn --inherit-agent` and Restart with refuse a
  legacy session, with a remedy: Clone alone for `agent clone`, a new launch for `spawn --inherit-agent`, Replace with
  for the others."
- Proposed detail: "Why: Replace with deletes the original session, so naming it to an agent that asked for a copy would
  steer the user toward a destructive action (R-33S1Z)."

#### PR 7

Both follow from the outcome. What the app does stays.

**R-SBZ3E**, `CONTRACT/destructive-consent.md`.

- Current summary: "A consent refusal deletes, replaces or stops nothing of the session's live agent or tabs (a
  Replace's new session already exists, and Restart's settle may end stray earlier launches before its final check),
  opens no prompt by itself, and the next attempt asks afresh from the current state (or skips again while Skip session
  confirmations is on)."
- Proposed summary: "A consent refusal deletes, replaces or stops nothing of the session's live agent or tabs (Replace's
  new session may already exist, and Restart's settle may end stray earlier launches before its final check), opens no
  prompt by itself, and the next attempt asks afresh from the current state (or skips again while Skip session
  confirmations is on)."
- Current detail, first sentence: "A Replace has already created its new session by the time of a refusal and reports
  both sessions."
- Proposed detail, instead of that sentence: "A Replace that is refused before it creates anything leaves only the old
  session (R-2PHC8). One that is refused when it removes the old session has already created the new one, and reports
  both sessions."

**R-MSEN9**, same file. The summary stays.

- Current detail, in part: "never to a state the user was not shown (except for the accepted 1-frame same-text
  failed-run re-arming gaps in open bulk modals, R-G7ACS, and in an open Replace with launcher before submission,
  R-2PHC8)."
- Proposed detail, in part: "never to a state the user was not shown. An accepted gap is where a directly integrated
  agent fails again with the same words on screen: one frame after the change, the answer covers the newer failed run,
  for as long as the question or launcher stays open. This applies to open bulk Stop, Delete, and Stop and suspend
  questions (R-G7ACS), and to an open Replace with launcher before submission (R-2PHC8)."

History, `spec-lore/HISTORY.md`, "Destructive consent": "2026-12-24 (R-SBZ3E, R-MSEN9): both rules now say what the app
already did. A Replace can also be refused before it creates anything, and the accepted failed-run gaps last as long as
the question or launcher stays open, not one frame; source: triage outcome
`trailing-consent-rules-misstate-replace-and-gaps.md`."

#### PR 8

**R-7KJS4**, same file. Follows from the outcome, which gives the reason. The summary stays.

- Current detail: "Accepted gap: a tab opened after such a prompt was shown is closed without its own consent."
- Proposed detail: "Accepted gap: a tab opened after such a prompt was shown is closed without its own consent. Why: the
  user cannot type into a tab while the question holds the keyboard."

History, same section: "2026-12-24 (R-7KJS4): the maintainer gave the reason for the accepted gap; source: triage
outcome `late-tab-closed-by-open-delete-question.md`."

#### PR 9

All follow from the outcome. No rule here is about security or approvals.

**R-H800G**, `crates/gui/farhelm-gui/src/store/CONTRACT.md`. The summary stays.

- Current detail: "The exceptions: a session terminal's grid (R-WZMRH), a directly integrated agent's transcript, which
  its surface builds from its own stream as a terminal builds its grid (R-CZFGC), and the values a view shows ahead of
  the store until its write's reply: the sidebar width (R-Z9VG6) and the terminal text size (R-KG94Z). A direct agent's
  prompt draft is the user's, never pushed, so keeping it (`drafts::PromptDrafts`) copies nothing of the store's."
- Proposed detail: "The exceptions: a session terminal's grid (R-WZMRH), a directly integrated agent's transcript, which
  its surface builds from its own stream as a terminal builds its grid (R-CZFGC), and a choice the user just made. A
  control may show its own pending choice until the save's reply, and an unsaved choice never applies outside that
  control, apart from the layout values R-51HMW names. A direct agent's prompt draft is the user's, never pushed, so
  keeping it (`drafts::PromptDrafts`) copies nothing of the store's."

**R-51HMW**, same file.

- Current summary: "Besides the sidebar width while the user moves it and the terminal text size after a step, no view
  keeps a copy of a value ahead of the store."
- Proposed summary: "A control may show its own pending choice until the save's reply, and an unsaved choice never
  applies outside that control, except the layout values named in detail."
- Current detail: "The sidebar width is shown ahead of the store while the user moves it and until its write's reply
  (R-Z9VG6), and the terminal text size is held the same way from a step until the helm replies to the latest write
  (R-KG94Z). No other view keeps such a copy. The two holds are separate code on purpose, and one shared mechanism waits
  until a third such value needs it."
- Proposed detail: "A control that saves at once, such as a switch in Settings, may show the choice that waits to be
  sent or is being saved. Everything else uses the value in the store, so a failed save leaves nothing to undo
  elsewhere. The open session is not such a choice: it is this window's own state and opens at once, and saving it as
  the last selection only serves later picks (R-D9AFP)." Then a new paragraph: "Some layout values apply at once, before
  they are saved. The sidebar width is shown ahead of the store while the user moves it and until its write's reply
  (R-Z9VG6), and the terminal text size is held the same way from a step until the helm replies to the latest write
  (R-KG94Z). These two holds are separate code on purpose. The list's Compact choice, a group's collapse (R-KBJZH) and
  the host rail's expansion are saved through `crates/gui/farhelm-gui/src/session_list/queued_preference.rs` and show
  the newest choice until the reply to its save. The list's order is saved the same way, but only its title and menu
  show the pending order."

**R-898GY**, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`.

- Current summary: "Because the store already shows a command's result at its reply, the GUI needs no optimistic updates
  except the sidebar's width while the user moves it and the terminal text size after a step."
- Proposed summary: "Because the store already shows a command's result at its reply, the GUI needs no optimistic
  updates: a control may show its own pending choice until that reply, and an unsaved choice never applies outside that
  control, except as R-51HMW says."
- Current detail: "Because the store already shows a command's result when its reply arrives, the GUI needs no
  optimistic updates, with two exceptions held in the GUI: the sidebar's width while the user moves it (R-Z9VG6), and
  the terminal text size from a step until the helm replies to the latest write (R-KG94Z)."
- Proposed detail: "Because the store already shows a command's result when its reply arrives, the GUI needs no
  optimistic updates. What applies before that reply is in `crates/gui/farhelm-gui/src/store/CONTRACT.md`, R-51HMW."

**R-Z9VG6**, `crates/gui/farhelm-gui/INTERNALS.md`. The summary stays.

- Current detail, in part: "an exception to the store's rule that views keep no copy of shared state (R-H800G; the
  terminal text size is the one other such value, R-51HMW)."
- Proposed detail, in part: "an exception to the store's rule that an unsaved choice applies nowhere outside its control
  (R-H800G; R-51HMW names the other layout values like it)."

**R-KG94Z**, `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`. The summary stays.

- Current detail, in part: "It is the second value held this way, beside the sidebar width (R-Z9VG6, R-51HMW)."
- Proposed detail, in part: "R-51HMW names every value that applies before it is saved." The sentence before it already
  compares the hold with the sidebar's, and the file is at its size limit.
- Its manifest gains `"R-MX3GK"` in `implements_rules`, because the terminal reads the saved link click choice that rule
  is about.

**R-MX3GK**, `CONTRACT/settings-and-preferences.md`.

- Heading: "A failed newest save reverts the shared choice" becomes "An unsaved choice applies nowhere else".
- Current summary: "A failed newest save of naming, frame colors, link clicks, the voice shortcut or microphone choice
  also reverts the shared choice used by mounted terminals and later actions."
- Proposed summary: "An unsaved naming, frame color, link click, voice shortcut or microphone choice shows only in its
  own control; mounted terminals and later actions use the saved choice, also after a failed save."
- Current detail: "For quick-launch naming, terminal-frame colors, terminal link clicks, the voice shortcut and the
  microphone choice, a failed newest save also reverts the shared (app-wide) choice. Mounted terminals and later actions
  cannot keep using a failed save. In particular, all three microphone pickers agree again on the helm's saved choice
  (R-KJ5VF)."
- Proposed detail: "For quick-launch naming, terminal-frame colors, terminal link clicks, the voice shortcut and the
  microphone choice, only the control the user changed may show the new choice before it is saved (R-GP73S). Mounted
  terminals and later actions use the helm's saved choice throughout, so they can never use one whose save failed. Where
  another rule says that such a choice applies at once, it means as soon as it is saved, in every open terminal. In
  particular, all three microphone pickers agree on the helm's saved choice once a save has failed (R-KJ5VF)."

**R-P8E54**, same file.

- Heading: "Copied trust-hint choices after a failed save" becomes "An unsaved trust-hint choice".
- Current summary: "A trust-hint choice copied into a reopened Settings or another mounted hint stops being current when
  its save fails; reopening never inherits the failed choice or alert."
- Proposed summary: "An unsaved trust-hint choice shows only in the control that made it: the Settings switch, or the
  hint whose Don't show again was pressed. Otherwise a mounted hint and a reopened Settings follow the saved choice, and
  reopening never inherits a failed choice or its alert."
- Current detail: "A trust-hint choice copied by a reopened Settings dialog or another mounted hint also stops being
  current when its save fails. Reopening Settings while that save is pending does not keep the failed choice alive or
  inherit the closed dialog's alert."
- Proposed detail: "A mounted hint never follows the pending choice of a Settings switch, only the saved one. Its own
  **Don't show again** hides it while that save is out, and a refused save brings it back (R-0G3BT). Reopening Settings
  while a trust-hint save is pending does not keep a choice alive that then fails, or inherit the closed dialog's
  alert."
- `enforced_by` gains
  `test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_band_follows_only_the_stored_dismissal`.

**R-8WHZV**, `crates/gui/farhelm-gui/src/settings/INTERNALS.md`. Follows from the principle.

- Current summary: "A trust hint's dismissal is a field of the pushed preference row that Settings and the hint band
  both read; trust and dismissal saves share the preference row's operation key, so one made while another is in flight
  is refused, and only the stored dismissal shows."
- Proposed summary: "A trust hint's dismissal is a field of the pushed preference row that Settings and the hint band
  both read; trust and dismissal saves share the preference row's operation key, so one made while another is in flight
  is refused, and the hint band follows only the stored dismissal, except that its own Don't show again hides it while
  that save is out."
- Current detail, in part: "The hint band follows only the stored dismissal, never a pending one, so after Don't show
  again the band stays until the helm confirms the save (`agent_trust.rs` and
  `crates/gui/farhelm-gui/src/session_pane/trust_band.rs` module docs)."
- Proposed detail, in part: "The hint band follows the stored dismissal, never the pending choice of a Settings switch.
  Its own Don't show again hides it at once, while that save is out, and a refused save brings it back (R-0G3BT;
  `agent_trust.rs` and `crates/gui/farhelm-gui/src/session_pane/trust_band.rs` module docs)."
- `enforced_by` gains
  `test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::dont_show_again_stores_the_shared_dismissal`.

**R-RPWDP**, `crates/farhelm-helm/src/launches/INTERNALS.md`. Follows from R-8WHZV, which the app already matches. The
rule has no detail and gets none.

- Current summary: "Trust switch writes go through the configuration save-order funnel; dismissals use the sparse
  per-field preference queue, with its pending-write overlays on fresh reads."
- Proposed summary: "Trust switches save through their own configuration routes and hint dismissals as sparse preference
  writes; the GUI queues neither, and a pending dismissal shows only as R-8WHZV says."

History:

- `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`: "2026-12-24 (R-51HMW, R-H800G, R-Z9VG6, R-KG94Z): the
  maintainer decided on one principle: a control may show its own pending choice until the save's reply, and an unsaved
  choice never applies outside that control. This replaces the 2026-12-08 decision, which allowed only the sidebar width
  and the terminal text size to show early; many switches and the list's queued preferences contradicted it. The plan
  kept the layout values that the app applies at once on purpose (sidebar width, terminal text size, Compact, a group's
  collapse, the host rail's expansion) as named exceptions, as the finding asked; source: triage outcome
  `unsaved-setting-rules-disagree.md`."
- `spec-lore/crates/farhelm-helm/src/ui_channel/HISTORY.md`: "2026-12-24 (R-898GY): the maintainer decided that a
  control may show its own pending choice until the save's reply, and that an unsaved choice never applies outside that
  control. R-51HMW holds the exceptions, and its history says why; source: triage outcome
  `unsaved-setting-rules-disagree.md`."
- `spec-lore/HISTORY.md`, "Settings and shared preferences": "2026-12-24 (R-MX3GK, R-P8E54): both rules described an
  unsaved choice that was already in use elsewhere and was taken back when its save failed. The app has no such copy:
  only the control the user changed shows the choice before it is saved. The maintainer decided to correct the rules;
  source: triage outcome `unsaved-setting-rules-disagree.md`."
- `spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md`: "2026-12-24 (R-8WHZV): the hint band's own Don't show
  again hides it while its save is out, as the app already did and tested. The 2026-12-08 entry said that only the
  stored dismissal shows; that holds for a choice made in Settings. The maintainer's principle that a control may show
  its own pending choice covers the band's button; source: triage outcome `unsaved-setting-rules-disagree.md`."
- `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`: "2026-12-24 (R-RPWDP): the rule described the previous app's
  save order and its preference queue, which showed a pending dismissal. The current app has neither: it sends one such
  save at a time and refuses another meanwhile (R-8WHZV). No behavior changed; source: triage outcome
  `unsaved-setting-rules-disagree.md`."

#### PR 10

All follow from the outcome.

**R-39S32**, `CONTRACT/session-list.md`.

- Current summary: "Each listing reply is cut at a fixed cap of a few hundred rows; a cut list says "could not read to
  the end", which means only that the cap was hit."
- Proposed summary: "Each listing reply is cut at a fixed cap of a few hundred rows; a cut list's count line says "list
  truncated", which means only that the cap was hit."
- Current detail, last sentence: "The wording "could not read to the end" means exactly that the cap was hit, never that
  something went wrong reading."
- Proposed detail, last sentence: "The wording "list truncated" means exactly that the cap was hit, never that something
  went wrong reading."

**R-CTQCG**, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`. The summary stays.

- Current detail, in part: "and the list's "could not read to the end" would be false."
- Proposed detail, in part: "and the list's "list truncated" would be false."

**R-CYJQ1**, `CONTRACT/session-list.md`.

- Current summary: "A truncated reply or an unsupported filter keeps its explicit warning instead of claiming a complete
  matching count."
- Proposed summary: "A truncated reply keeps its explicit warning instead of claiming a complete matching count."

**R-XDAA9**, same file. The summary stays.

- Current detail, last sentence: "The filters and any truncation or unsupported-filter warning remain available."
- Proposed detail, last sentence: "The filters and any truncation warning remain available."

History, `spec-lore/HISTORY.md`, "Sessions list and session view": "2026-12-24 (R-CYJQ1, R-XDAA9): the promise of a
warning about an unsupported filter was removed. It answered an old helm that ignored a filter; today's helm applies the
list's query or refuses it; source: triage outcome `cut-session-list-wording-differs-from-spec.md`."

### Concerns

- R-3BX7G (supervisor wire): no. `farhelm-proto` changes only in comments.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer, updater and uninstall layout): no.
- Does an older or newer component see something different: no.
- Does something change that survives a restart: no. The restart rules describe what already happens.
- Installer, updater, Mac bundle or release site: no.
- Command line or what an agent sees: no. R-EY4Z6 states the text `farhelm agent clone` already gives.
- Outbound connection, credential, trust decision or destructive action: no change in behavior. PRs 7 and 8 correct
  rules about destructive actions (`CONTRACT/destructive-consent.md`), as the triage outcomes decided.
- Per-harness or per-provider branch: no.

## Release note

No release note needed.
