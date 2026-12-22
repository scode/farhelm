# Act only on what the window has shown

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

## Goal

A key or click aimed at the old screen must not confirm something the user has never seen. Six of Farhelm's questions
already ignore an answer until they have been on screen. The other 22 don't: an Enter pressed just as Uninstall's
question arrives can uninstall Farhelm from a host. The six switches in a host's own settings can flip to a value the
user didn't mean, such as letting agents start YOLO sessions there without asking. Separately, Stop and suspend on
marked sessions can freeze a selected session instead of stopping it when that session drops out of the selection.

Acceptance criteria:

- Every question ignores its confirming answer and any extra answer until the question has been on screen. Cancel and
  Escape work immediately. This holds for centered, anchored and inline questions.
- An ignored press is never replayed.
- The questions for uninstalling Farhelm from a host, setting up a host and creating a sandbox in Add host start on
  Cancel. So does the question that Re-run asks for a host whose setup failed.
- The five permission switches and the Tailscale switch in a host's settings change only to the opposite of the value on
  screen. A press before that value is on screen does nothing and saves nothing.
- If a session that Stop and suspend was going to stop is no longer selected and shown, Farhelm sends nothing to that
  session's host. That includes a session the user unmarked while Farhelm was checking activity. The host's remaining
  selected sessions stay marked and say that the selection changed. Other hosts go on as they do for any mixed
  selection: if the host still has marked rows, one question lists them as skipped, and nothing is sent if the user
  moved on meanwhile. If the session that left was the host's only one, there is nothing to list, and the other hosts go
  on as if it had never been selected. Confirming a question that reworded itself, because a session was deleted for
  example, accepts its shorter list.

This plan runs after nothing. It can start as soon as it is queued.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Act only on what the window has shown.** Confirmation dialogs ignore an answer until they have been on screen, and
  > again after a refusal. Bulk Stop and suspend leaves a host alone when one of its selected sessions drops out of the
  > selection. Items 3 and 10.

  The wait after a refusal has already landed (#5941).

- **The maintainer's decisions**, 2026-12-22, on two planning pages:
  - Every question waits until it is on screen, with the exact wording of R-45WFZ and R-GYPW2 below.
  - Unmarking a session while Farhelm checks activity leaves its host alone, with the exact wording of R-KS7NC below.
    Because the leftover rows need a question, and none opens once the user has clicked or typed, this usually sends
    nothing to the other hosts either.
  - "Cancel for all three": uninstalling Farhelm from a host, host setup and creating a sandbox in Add host start on
    Cancel, with the exact wording of R-YNKQ8 below. It costs one Tab for someone who confirms by keyboard.
- **Repository rules**: see `## Spec compliance`.
- **Planner's choices**, open to challenge:
  - No question can opt out of the wait. The GUI builds a product question in 28 places. Each opens from a press or a
    late reply, and no code answers one for the user, so an opt-out would be unused.
  - Re-run on a failed setup starts on Cancel too. It opens the same two questions through the same two functions, and
    also only once the host has been checked, so R-DJG9G covers it.
  - The guard for the host switches is the one every other Settings switch already uses, made reachable from Hosts.

Background, evidence and rejected alternatives: `lore/2026-12-22-structural-improvement-assessment.md`, items 3 and 10.
That file is a dated record. Where it and this file differ, this file wins.

## Out of scope

- A general "consequential button" type, or one owner for every view's shown-action state. The views differ in what they
  must compare, and existing helpers already cover them.
- Guarding every checkbox. Draft fields and the Hosts Details switch stay as they are.
- The app's own automatic update switch (`settings/app.rs`). It has the same early-press fault and still departs from
  R-DT3YT. A wrong flip is trivially undone (R-NX2GG) and gives no agent or host any permission. Say so in the final
  report.
- Where any other question starts. Plain host removal and the rest of R-YNKQ8's first list stay on the confirming
  button.
- A shared pipeline for single and bulk environment actions. Eligibility is already shared and the rest differs on
  purpose.
- Changing how an open bulk question describes a session that was deleted meanwhile
  (`review_feedback_queue/trailing-bulk-env-reword-moves-gone-target-to-others.md`). It only warns too much.
- Reporting a single Stop and suspend whose question never opened because the user moved on
  (`review_feedback_queue/trailing-single-stop-suspend-moved-on-silent-drop.md`).
- An answer that changes from unavailable to available while its words stay the same. It can still be pressed before
  that shows, as today. The same goes for a refusal's reason that is scrolled out of view in a long question. Mention
  both in the final report.

## Implementation outline

GPUI redraws a changed window before it hands over a key, and that frame isn't on screen yet. `prompt::when_shown` says
when a frame is. `ActionFrame` in `crates/gui/farhelm-gui/src/prompt.rs` holds what a control may act on once its frame
was shown. Use these. Don't add another signal, timer or delay.

Paths below are relative to `crates/gui/farhelm-gui/src/`.

### Questions (`prompt.rs`)

- `Prompt` counts wordings: `wording` is what the question says now, `drawn_wording` is the newest one shown. `answer`
  already refuses everything but Cancel while they differ, `render` already asks `when_shown` to catch up, and `reword`,
  `Inline::refresh_value` and a refusal already add one. Leave all of that as it is.
- In `build`, start every question at `wording: 1, drawn_wording: 0`. Delete the `wait_until_shown` field and builder
  and their six callers, with the comments that explain each opt-in: `hosts/add.rs`, `hosts/lifecycle.rs`,
  `launcher/view/hook_question.rs`, `launcher/view/yolo_question.rs`, `session_list/environment.rs` and
  `session_list/bulk_environment.rs`. Keep `starts_on_cancel` where it is.
- Test helpers keep their meaning. Only the docs on `test_support::show_next_frame` change, if they still name only some
  questions.
- Update the module docs (the reword paragraph and the "R-MJERP lets input delivered before a redraw run" sentence) and
  the docs on `answer`, `Open::reword` and the `wording` field. Cite R-45WFZ rather than restating it. The doc comment
  on `an_answer_after_a_reword_acts_on_the_new_value_once_it_is_shown` in `prompt_tests.rs` paraphrases the rule's old
  title, so update it too.

Enter also reaches the confirming answer through the dialog's main action, which calls the same `answer`, so it needs no
code of its own.

### Host questions that arrive late (`hosts/uninstall.rs`, `hosts/setup.rs`)

Add `.starts_on_cancel()` in three places: `confirm` in `hosts/uninstall.rs`, and `confirm` and `confirm_creation` in
`hosts/setup.rs`. No condition is needed. Each of these questions opens only when the helm's answer to a check or a plan
arrives: Uninstall's plan, the check behind Add and Continue (an agent's Add request included), and the check behind
Re-run. None opens straight from the press.

Correct the comments that say focus starts on the confirming button: the module docs of `hosts/uninstall.rs` ("where
focus starts (R-YNKQ8: host uninstall starts on the action asked for)") and of `hosts/setup.rs` ("Set up, where focus
starts", and the same for "Create sandbox"), the docs of the tests listed under PR 1, the golden setups
`host_add_setup_plan_setup` ("focus on Set up"), `host_add_tensorlake_creation_setup` ("focus on Create sandbox") and
`host_uninstall_confirmation_setup` ("focus on Uninstall"), and the statements about these questions' starting focus in
`docs/gpui/parity/settings-and-hosts.md`. One of those argues that R-DJG9G doesn't apply to host setup. Replace the
argument with the 2026-12-22 decision. Leave `prompt_body_setup` in `goldens/foundations.rs` alone: it builds its own
sample question, which still starts on Set up.

### Switches in a host's settings (`hosts/settings.rs`)

`configured::presented_switch` in `settings/configured.rs` is the guarded constructor that every other Settings switch
uses. It captures the opposite of the drawn value and hands it to the press only once shown. Two places in
`hosts/settings.rs` still build a plain `Checkbox` whose press sends the opposite of whatever the switch holds by then:

- `permission_row`: Start YOLO sessions, Manage sessions on this host, Run farhelm commands, Open links and Open
  local-network links, each "without asking".
- `tailscale_row`: Tailscale host, which decides how Farhelm checks the host's SSH key.

Make the function reachable from Hosts by re-exporting it from `settings.rs` as `pub(crate)`, as `Refused` and others
are. It takes a `&'static str` id and `Permission::id()` returns a `String`, so let it take `impl Into<SharedString>`,
which `Checkbox::new` already accepts. Then use it in both rows. Keep each row's focus handle, content, failure lines
and callback. Pass `window` and a mutable `cx` through `page_content`, `connection`, `permissions`, `permission_row` and
`tailscale_row`. Update the function's docs, which speak of "a Settings switch".

A failed save restores the old value as today, and the restored value must be shown before a press can change it.

### Bulk Stop and suspend (`session_list/bulk_environment.rs`)

`require_complete_stops(drawn)` marks a host's remaining rows with "The selection changed. Check the sessions and try
again." when one of the Stop targets in `drawn` is gone. Three functions recheck an action: `bulk_environment` at the
press, `after_activity` after the reads and `send_environments` before the request. Each runs `checked` with
`Stage::Frozen` and then `still_shown`, but only `send_environments` goes on to `require_complete_stops`. Without a
question its `drawn` is the already shortened list, so it finds nothing.

Make one `SessionList` method that takes `drawn` and returns the current action with all three steps applied, and call
it in all three places instead of repeating the sequence. `drawn` is the action the button showed in `bulk_environment`,
the one saved at the press in `after_activity`, and in `send_environments` the question as last shown when there was
one. In `bulk_environment`, `exclude_reading` still comes after it. In `after_activity` it comes before `offered()` and
`asks`.

What then happens in each case:

- The only host is affected: nothing is sent, no question opens, and `explain` writes the reason on the rows still in
  the list. The checking state has already been cleared.
- Another host is still eligible: if the affected host has rows left, the question opens, because a skipped row always
  asks, and lists them as skipped. If it has none, the other hosts are judged on their own.
- The user moved on and a question is needed: the rows explain it, as today, and no host is sent anything. This includes
  unmarking by click or key during the check when another host is still eligible: the withheld host makes a question
  necessary, and a question doesn't open for a user who has moved on. If the unmarked session was the only one selected
  on its host, that host just drops out, as today: nothing is listed as skipped, and the other hosts go on without a
  question if none of them needs one.
- Suspend and Resume: unchanged, since the function returns at once for them.
- A session marked during the check still never joins the request.
- A session deleted before the question opens counts as gone too. Deleted while the question is open, it rewords the
  question as today, and Confirm then acts on the new words.
- The host itself rules the action out during the check, or a session moved to another host: those rows keep their own
  reason, as today. `require_complete_stops` only marks rows that are still eligible.

Update the docs on `require_complete_stops`, on `HostActivity` in `session_list/environment.rs` and on the renamed test,
which say that a dropped Stop target freezes with its host. Cite R-KS7NC. Check the doc on `Disclosure::new` too: it
still holds only for a target excluded while a question is open.

## Expected complexity

- **Extends:** the prompt's wording count, the existing guarded switch constructor and `require_complete_stops`.
- **New types, state, messages or saved fields:** none. One `SessionList` method replaces three copies of a sequence.
  One field, its builder and six opt-in calls disappear.
- **Modules touched:** `prompt`, `launcher` (removing two opt-ins only), `session_list`, `hosts` and `settings` (the
  switch constructor's signature and visibility only) in the GUI crate. Six rule texts and three history files. Nothing
  in the helm, the supervisor or the protocol.
- **Most likely to grow:** tests that send raw input without showing a frame, tests that press Enter to confirm host
  setup or a new sandbox, and passing `window` through the drawing functions of a host's settings. Most tests use the
  `click` and `keys` helpers, which show a frame first and need no change.

Signs that the work has outgrown this plan:

- a question needs an opt-out, a delay or a second notion of "shown";
- a host question needs to know whether it arrived late to decide where it starts;
- a guarded switch needs state saved in its dialog, or a feature's save logic has to change;
- the bulk recheck or the guarded switch ends up in more than one copy;
- bulk Stop and suspend needs to remember more than the action saved at the press, a change to the helm's route, or a
  different way of rewording an open question;
- test helpers have to change meaning to make the suite pass.

## PRs

1. **`plan/act-on-shown-frame/01-questions`**, `fix: wait for a question to appear before answering it`.
   - Contains: the Questions and the Host questions sections.
   - Test in `prompt_tests.rs`: `a_question_takes_no_answer_until_it_is_on_screen` (centered, anchored and inline; raw
     Enter on Confirm and raw Space on an extra answer do nothing before the frame is shown, a fresh press afterwards
     acts once, and Cancel acts before it). The existing tests of the six opt-ins must pass unchanged.
   - Tests for the starting button: change the focus assertion from `prompt-confirm` to `prompt-cancel` in
     `the_menus_uninstall_plans_asks_runs_and_leaves_a_notice` (`hosts/uninstall/tests.rs`),
     `a_plan_opens_the_setup_confirmation_in_place_of_add_host` and the Re-run test that asserts it
     (`hosts/setup/tests.rs`), and `a_session_owned_rerun_discloses_the_sessions_lifetime`
     (`hosts/environment_tests.rs`), and in `hosts/add/tensorlake_tests.rs`
     `continue_asks_for_the_plan_and_the_question_shows_its_size_steps_and_billing`,
     `the_smallest_window_keeps_copy_plan_and_the_answers_reachable` and
     `back_reopens_add_host_with_the_fields_kept_and_continue_asks_for_the_edited_name`. Two of them then confirm with
     Enter: move to the confirming button first. Fix the doc comments that name the old start.
   - Add `enter_on_a_late_host_question_changes_nothing` beside them, or one such test per file if that is simpler: for
     Uninstall, host setup and a new sandbox, Enter once the question is on screen closes it and sends no uninstall,
     setup or create request. Plain host removal's tests must pass unchanged.
   - Spec edits: R-45WFZ, R-GYPW2, R-YNKQ8, R-HW2HV and R-A4B89, with the history entries below.
   - Changelog: `releasing/changelog.d/question-waits-until-shown.md`, `kind: fixed`, and
     `releasing/changelog.d/host-questions-start-on-cancel.md`, `kind: changed`.
2. **`plan/act-on-shown-frame/02-host-switches`**, `fix: keep host switches from flipping to an unseen value`.
   - Contains: the Switches in a host's settings section.
   - Tests in `hosts/settings/tests.rs`, modelled on the presentation tests that `settings/tests.rs` has for the other
     switches: for one permission switch and for Tailscale, change the value (a refused save or a push), press Space
     before the frame is shown and see no request, then press again afterwards and see the opposite of the visible value
     sent.
   - Spec edits: no rule text, since R-DT3YT and R-TS3VJ already require this. Add the new tests to R-DT3YT's
     `enforced_by`, which names only `review`.
   - Changelog: extend `releasing/changelog.d/settings-switches-wait.md`, which announces the same fix for the other
     switches. If a stable release has shipped it by then, add a `kind: fixed` fragment instead.
3. **`plan/act-on-shown-frame/03-marked-stop-and-suspend`**, `fix: leave a host alone when a marked session drops out`.
   - Contains: the Bulk Stop and suspend section.
   - Tests in `session_list/bulk_environment_tests.rs`: `a_stop_target_filtered_out_during_the_check_withholds_its_host`
     (two sessions on one host, one leaves the filtered list while activity is read and is now idle with a tab: no
     question, no request, the other stays marked with the reason),
     `a_stop_target_gone_before_the_press_withholds_its_host` (it leaves between drawing and pressing: not even the
     activity read is sent), `a_withheld_host_leaves_the_others_going` (a second host still gets its question and, once
     confirmed, its request) and `a_host_that_loses_its_only_target_asks_nothing` (the session that leaves was its
     host's only one and the other host is quiet: no question, and one request for the other host). The last one passes
     before the change too.
   - Rename `a_removed_stop_target_becomes_a_bystander` to `a_stop_target_unmarked_during_the_check_withholds_its_host`.
     It pins the old behavior, which the maintainer has decided against. It now expects no question, no request and the
     reason on the remaining row. Keep its check that a newly marked session never joins. Also unmark with a real click
     while a second host is being checked, and expect no request and "not started" on that host's rows.
   - `a_deleted_stop_target_only_narrows_an_open_question`: with a question open for two sessions on one host, one is
     deleted, the question rewords, and Confirm sends the request for the other. This passes before the change too. It
     marks the limit of the new rule.
   - `filtering_a_stop_target_withholds_its_host` must pass unchanged.
   - Spec edits: R-KS7NC, with a dated entry in `spec-lore/HISTORY.md`.
   - Changelog: this feature hasn't been released, so edit `releasing/changelog.d/grouped-host-stop.md` instead of
     adding a fragment. If a stable release has shipped it by then, add a `kind: fixed` fragment.
   - Removes `trailing-bulk-stop-suspend-skips-require-complete-stops.md` and its `INDEX.md` entry, and the TODO entry
     quoted above.

## Validation

- Per PR, run the named tests and their modules in `farhelm-gui` through `scripts/record-test-run.py`, as
  `.agents/narrow-tests.md` shows.
- After PR 1, run all of `farhelm-gui`'s library tests, because every question changes. Do it once more on the whole
  stack.
- For each new test, confirm that it fails without the fix, except the two in PR 3 that pin today's behavior.
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt` and `python3 -B scripts/check-gui-lints.py`.
- `python -B scripts/check-test-sleeps.py`, with the interpreter `docs/test-sleep-check.md` describes.
- `python3 -B scripts/spec-for check` and `python3 releasing/check-changelog.py format`.
- Run `scripts/gui-e2e-smoke.py` once on the whole stack: it answers questions in the real app, where frames arrive on
  their own.
- The starting button is drawn with a focus ring, so the screenshot goldens of the three host questions can change. In
  PR 1, compare `host-add-setup-plan`, `host-uninstall-confirmation` and the Tensorlake creation question's picture as
  `.agents/validation.md` describes, and update those whose only difference is which button has focus. No other golden
  should change.
- Don't run the helm, supervisor, installer or provisioning suites. Nothing there changes.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/act-on-shown-frame`: find its `log.md` with
  `cargo xtask records path plan/act-on-shown-frame` once you hold the claim. If it exists, read it, check it against
  the open PRs and resume. Follow the `agent-resumeable` skill with that file.
- **Setup, blocking and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Do the work at your own model and effort. Don't send any of it to a weaker model or a lower
  effort, and don't load `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is active, stop it. Sub-agents
  at your own model and effort are fine where they save time. The sub-agents in `plans/AGENTS.md`, "Sub-agents this file
  requires" are exempt from this rule, the spec-compliance review among them.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin`, or on this plan's own open PRs when resuming,
  never on another plan's. PRs stay drafts, and you never merge. Reshape a PR that needs correcting instead of adding a
  correction on top.
- **Review gate.** Before finishing a PR, have it reviewed by an Opus agent at high reasoning effort, in a fresh
  context, with this charter: review the PR's changes for correctness (bugs, unhandled cases, broken invariants, wrong
  behavior against this goal's acceptance criteria), design (whether the shape fits the codebase and the goal, and
  whether a simpler one would) and idiomatic code; report findings to a named file, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix; edit nothing and touch no version control. Give it the
  checkout root, the commit range, this file and the findings path. For test changes also give it
  `.agents/test-authoring.md` verbatim. Launch it natively or with the `scode-harness-shellout` skill. Address the
  findings before moving on.
- **Complexity gate.** `## Expected complexity` says what this work should take. When finishing it appears to need
  significant complexity beyond that, stop building that part and block for the maintainer's assessment. Judge by kind,
  never by line count: a new mechanism or persistent state, a new protocol or saved-format change, a compatibility
  layer, a second copy of something that exists, a rule that every caller now has to remember, a change spreading into
  modules the outline doesn't name, or repeated review findings on the same part. More code of the expected kind isn't a
  reason to block, and neither is a small helper. Before blocking, have a fresh-context sub-agent at your own model
  check that the need is real and that no existing facility or simpler design would do; if one would, use it and log a
  DECISION. The block says what the plan expected, what turned out to be needed and why, the simplest way to do it, what
  a smaller version would leave out, and your recommendation. Finish independent parts first. **This block needs the
  maintainer's own authorization** (`AGENTS.md`, "Unattended runs"). Say so in its first line. The landing monitor must
  leave it for the maintainer (`plans/.agents/landing.md`, "Answering blocks").
- **Resource watchdog.** Before the first delegation or build, start the `scode-build-goal` skill's `scripts/watchdog`
  as that skill's "Resource watchdog" section describes. Put its status file at
  `farhelm-plan-act-on-shown-frame-watchdog.json` in the parent directory of the checkout. Run its `check` before each
  heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

Every PR above exists as a draft, has passed its review gate, and together they meet the acceptance criteria. The latest
`## Decisions` entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- R-G9KB0: input uses the target, consent and preconditions of the frame the user was shown, or is ignored.
- R-5NHH8 and R-MJERP: early input is accepted in general. This work narrows where that applies and doesn't remove
  either rule. The wait on harmless questions goes further than the spec asks. Say so in PR 1's description.
- R-XRNS6: destructive confirmations and launches that retire a session act only on what was shown. Its text and
  R-VMEW7's landed on 2026-12-22 and don't change here.
- R-VMEW7: after a refusal, Cancel works at once and the other answers wait for the refusal to be on screen.
- R-YT23K: named guards still hold.
- R-MSEN9: a destructive confirmation authorizes only what the prompt on screen said.
- R-CYFE7, R-DT3YT, R-TS3VJ: answers and controls act on what was shown, and shown means presented, not drawn.
- R-9BG71, R-5939G: destructive requests carry the state shown. Request guards don't change.
- R-6DWQA: the YOLO and hook questions keep their warnings live until answered.
- R-0G28N, R-QBE86, R-X70QV: extra answers, their order, and which questions can fail and stay open.
- R-2TZ5M: live state may still refuse a press that was shown.
- R-DAVT7, R-MND9D: how rewording works.
- R-HJR7J, R-53Q3V: where focus goes after a refusal, and that a fresh Enter retries once the answer is re-armed.
- R-0GZCQ: a refused answer shows its reason and doesn't close its question.
- R-JM7S7, R-9K1CK: Enter on the dialog, and a held or composing Enter.
- R-KJ5VF: the header, row menu, marked sessions and Hosts ask the same question the same way.
- R-DJG9G, R-4PAGG: a question that arrives later, or warns of an unexpected risk, starts on Cancel. R-DJG9G's text
  doesn't change. Add the three host tests to its `enforced_by`.
- R-HXPNJ, R-CR7XB, R-BTHWQ, R-N0VYH, R-0QQ0X: when Suspend and Stop and suspend ask, and what skipping covers.
- R-MVW5B, R-WDCMN: how the bulk question lists skips, and its dismissal.
- R-V4P1S, R-8E0C9: what moving on means, and that no question opens then.
- R-ETMN8, R-08Z5Q: a pending launch rules out its host, and one place decides what is available.
- R-YRP81, R-H0WDZ: one request per host, checked as a group. Plain bulk Stop stays as it is (R-RY01J).
- R-D008V: the Suspend confirmation's title, answers and dismissal.
- R-JNWNQ, R-CCZG5, R-QNYE5, R-KND66: what Stop and suspend offers, and its failure and deadline notices.
- R-G7ACS: a bulk question can lose targets but never gain them, and once reworded it authorizes what it then says.
- R-87FAP: every withheld row says why, with the host's own reason when the host is the cause, and a busy marked session
  holds back its host.
- R-Q4DVY, R-PTEYX, R-83Z5B, R-7VQSH: which marks count, stay and clear. Accepted work isn't cancelled.
- R-V6G9Y, R-W3WBW, R-5BEXS: the launcher's YOLO and hook questions, which lose their opt-in and nothing else.
- R-1FQYB, R-F21VA, R-2BNDN, R-AFB81, R-7QNC4: the sandbox questions' answers, Back, Cancel, and what skips the one for
  a new host.
- R-ZQNZD: focus wording in other files follows the keyboard-focus rules. It is why R-HW2HV and R-A4B89 change.
- R-KTTYS: host setup goes ahead only on confirmation.
- R-K4QZE: an agent's Add always asks when Farhelm must be installed. That question also starts on Cancel now.
- R-D9RM5: uninstall shows its plan and changes nothing until confirmed.
- R-R1GH5: a late plan or confirmation stays with the host entry it started from.
- R-J6JKN: the launcher's inline sandbox question keeps its own answers and starting focus.
- R-J6JCW: what changing the Tailscale setting does.
- R-Y3802, R-CST9V, R-VCJH0: what the Hosts switches mean.
- R-532BN, R-4WE27, R-M77NW, R-050NV, R-X8BGV: each host permission switch shows and changes its own stored value.
- R-1PRZX, R-ZAXXN, R-GP73S: a switch's change counts once saved, and a refused save restores and shows the stored
  choice.
- R-48XTJ: shared code doesn't branch on an agent or provider.
- R-F64VS, R-SMCM7, R-4DGJ9: maintainer decisions are raised, recorded and dated.
- R-6A4K7, R-T7BJX: GPUI redraw and test rules.

### Must change

- **R-45WFZ**, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, PR 1. Consent guard. **Exact text approved by the
  maintainer on 2026-12-22.**
  - Current summary: "A non-Cancel answer after a reword does nothing until a frame showing the new words is on screen."
  - New summary: "A non-Cancel answer does nothing until a frame showing what the question now asks is on screen: when
    it opens, after a reword or a change to its live warning or launch, and after a refusal, whose reason must be on
    screen."
  - Current title: "Old answers cannot authorize new words". New title: "Answers wait until the question is on screen".
  - Current detail: "Beyond R-G7ACS (a changed bulk target rewords the question and nothing dispatches by itself): an
    answer other than Cancel that arrives after a reword and before a frame showing the new words is on screen does
    nothing. Shown, not drawn, because GPUI draws a dirty window before it handles a key and shows that frame only at
    the next frame."
  - New detail: "Beyond R-G7ACS (a changed bulk target rewords the question and nothing dispatches by itself): an answer
    other than Cancel does nothing until a frame showing what the question now asks is on screen. The wait starts when
    the question opens and again after each reword, each change to the live warning or launch an inline question's
    answers carry, and each refusal, whose reason must be on screen. An ignored press isn't replayed. No question opts
    out. Shown, not drawn, because GPUI draws a dirty window before it handles a key and shows that frame only at the
    next frame."
  - Add the new prompt test to `enforced_by`. In the summary, move the rule from the rewording group to the one on
    answers.
  - In `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`, under "Decisions": "2026-12-22 (R-45WFZ, R-GYPW2): the
    maintainer decided that every question's answers other than Cancel wait until the question is on screen, and
    approved the wording. No question opts out, because none needed to. Before, only six questions opted in, besides
    reworded questions, inline questions whose live warning or launch changed, and refusals; source: the maintainer's
    planning answers of 2026-12-22 for the `act-on-shown-frame` plan."
- **R-GYPW2**, same file, PR 1. Consent guard. **Exact text approved by the maintainer on 2026-12-22.** The behavior has
  already landed.
  - Current summary text: "Failure shows the reason in the question and re-arms the answers,"
  - New summary text: "Failure shows the reason in the question, re-arms Cancel at once and the other answers once the
    reason is on screen (R-45WFZ),"
  - Current detail text: "failure shows the reason inside it and arms the answers again"
  - New detail text: "failure shows the reason inside it, arms Cancel again at once, and arms the other answers once the
    reason is on screen (R-45WFZ)"
- **R-YNKQ8**, `CONTRACT/keyboard-focus.md`, PR 1. **Exact text approved by the maintainer on 2026-12-22, second
  planning page.** The detail stays.
  - Current summary: "The confirmations for session Stop, Delete, Replace and Restart, tab close, host setup, ordinary
    host removal and uninstall, and permanent trash deletion start on the confirming button, or on Cancel when it is
    disabled; deleting a disposable sandbox or container host, or replacing the configuration through an import, starts
    on Cancel (R-4PAGG)."
  - New summary: "The confirmations for session Stop, Delete, Replace and Restart, tab close, ordinary host removal and
    permanent trash deletion start on the confirming button, or on Cancel when it is disabled; host setup, uninstalling
    Farhelm from a host and creating a sandbox in Add host start on Cancel (R-DJG9G), as does deleting a disposable
    sandbox or container host, or replacing the configuration through an import (R-4PAGG)."
  - In `spec-lore/HISTORY.md`, under "Maintainer-confirmed decisions": "2026-12-22 (R-YNKQ8, R-DJG9G, R-HW2HV): the
    maintainer decided that host setup, uninstalling Farhelm from a host and creating a sandbox in Add host start on
    Cancel, and approved R-YNKQ8's wording. These questions open only once Farhelm has checked the host, so an Enter
    pressed just after one appeared went ahead. R-YNKQ8 listed setup and uninstall among the confirmations that start on
    the confirming button, while R-DJG9G said that questions arriving later start on their harmless answer; source: the
    maintainer's second planning page of 2026-12-22 for the `act-on-shown-frame` plan."
- **R-HW2HV**, `CONTRACT/tensorlake-hosts.md`, PR 1. Follows from the R-YNKQ8 decision, which made this sentence false.
  The maintainer hasn't seen these words.
  - Current summary text: "Create has initial focus for the requested plan. Only Add offers Back."
  - New summary text: "Cancel has initial focus (R-YNKQ8, R-DJG9G). Only Add offers Back."
- **R-A4B89**, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, PR 1. Follows from the same decision. The maintainer
  hasn't seen these words.
  - Current summary: "When the requested creation offer opens in the centered setup prompt after Add closes, focus moves
    to Create once; ordinary field and busy redraws do not repeat it."
  - New summary: "When the requested creation offer opens in the centered setup prompt after Add closes, focus moves to
    Cancel once; ordinary field and busy redraws do not repeat it."
  - Current title: "Focus moves to Create once". New title: "Focus moves to Cancel once".
  - Current detail text: "The initial focus on Create applies to the requested setup plan (R-YNKQ8). Unexpected
    questions still start on Cancel (R-4PAGG)."
  - New detail text: "Otherwise it starts on Cancel, because it arrives later than the press that asked for it (R-YNKQ8,
    R-DJG9G)."
  - In `spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md`: "2026-12-22 (R-A4B89): the maintainer's decision on
    R-YNKQ8 moved this question's initial focus from Create to Cancel, replacing that part of the 2026-12-21 decision;
    source: the `act-on-shown-frame` plan."
- **R-KS7NC**, `CONTRACT/session-list.md`, PR 3. **Exact text approved by the maintainer on 2026-12-22.**
  - Current summary text: "Each action takes all eligible marked sessions on a host together or none of them."
  - New summary text: "Each action takes all eligible marked sessions on a host together or none of them, and Stop and
    suspend leaves a host alone when a session it would have stopped drops out before the request (reworded questions:
    detail)."
  - Current detail text: "Check the marks, host phase and pending launches again after the reads and before dispatch."
  - New detail text: "Check the marks, host phase and pending launches again after the reads and before dispatch. For
    Stop and suspend, compare with the action pressed or, once a question is open, the question as last shown. If a
    session that would have stopped has since been unmarked, hidden, deleted, retired or moved to another host, send
    nothing to its original host. Say that the selection changed on each other target there that is still marked and
    displayed. A row the action already excludes for its own or its host's reason shows that reason instead. These rows
    count as skipped, so the other hosts go on under R-BTHWQ. Confirming a reworded question accepts its shorter list
    (R-G7ACS)."
  - Add PR 3's new and renamed tests and `filtering_a_stop_target_withholds_its_host` to `enforced_by`.
  - In `spec-lore/HISTORY.md`, beside the 2026-12-20 entry that names R-KS7NC: "2026-12-22 (R-KS7NC): the maintainer
    decided that Stop and suspend leaves a host alone when one of its selected sessions drops out before the request,
    unmarking included. Before, a session unmarked during the activity check froze with the rest of the host; source:
    the maintainer's planning answers of 2026-12-22 for the `act-on-shown-frame` plan."

### Concern checklist

- Does it change what a helm or supervisor sends or accepts (R-3BX7G)? No. Routes and bodies stay the same.
- Running terminal or agent hosts, adoption, replay (R-6D400)? No.
- What the app fetches from Farhelm's sites (R-RDJKN)? No.
- What survives a restart or an older build reads (R-ZM4W8)? No. Nothing is stored.
- Sessions started by an older build (R-QMPWJ)? No.
- Installer, updater, uninstall or release output (R-C5698)? No. Only the app's question before a host's uninstall
  changes.
- Destructive consent? Yes. Opened `CONTRACT/destructive-consent.md`. Every change makes consent stricter.
- Trust and permission switches? Yes. Opened `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` and the switch rules in
  `CONTRACT/agent-cli-approvals.md`, `CONTRACT/open-url-and-tunnels.md` and `CONTRACT/hosts-provisioning.md`. What a
  switch permits doesn't change, only which press can change it.
- Keyboard and focus? Yes. Opened `CONTRACT/keyboard-focus.md`, `CONTRACT/tensorlake-hosts.md` and
  `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`. Three questions move to the start R-DJG9G requires.
- Accessibility? No new control, name or role. A screen reader's press goes through the same answer and waits the same
  way.
- Per-agent or per-provider behavior? No.
- User-visible wording? None in the app. The existing "The selection changed" sentence appears in more cases.

## Release note

No release note needed.
